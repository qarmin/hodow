//! GPU time of a frame from `EXT_disjoint_timer_query`, when the driver offers it. Many OpenGL ES drivers do not, and
//! the answer is then "not known", never a guess. Untested on a driver that has it.

use std::time::Duration;

use hodow_gpu::opengl::burn::has_extension;

const EXTENSION: &str = "GL_EXT_disjoint_timer_query";
const POLL: Duration = Duration::from_micros(200);
const GIVE_UP: Duration = Duration::from_millis(500);

pub struct GpuTimer;

pub struct Started(u32);

impl GpuTimer {
    pub fn new() -> Option<Self> {
        let usable =
            unsafe { has_extension(EXTENSION) } && gl::GetQueryObjectui64v::is_loaded() && gl::GenQueries::is_loaded();
        usable.then_some(Self)
    }

    pub fn begin(&self) -> Started {
        let mut query = 0;
        unsafe {
            gl::GenQueries(1, &mut query);
            gl::BeginQuery(gl::TIME_ELAPSED, query);
        }
        Started(query)
    }
}

impl Started {
    /// `None` when the answer did not come in time (a disjoint counter is not checked)
    pub fn end(self) -> Option<Duration> {
        let query = self.0;
        let mut nanoseconds = 0_u64;
        let mut waited = Duration::ZERO;
        let mut ready = 0;
        unsafe {
            gl::EndQuery(gl::TIME_ELAPSED);
            while ready == 0 && waited < GIVE_UP {
                gl::GetQueryObjectuiv(query, gl::QUERY_RESULT_AVAILABLE, &mut ready);
                if ready == 0 {
                    std::thread::sleep(POLL);
                    waited += POLL;
                }
            }
            if ready != 0 {
                gl::GetQueryObjectui64v(query, gl::QUERY_RESULT, &mut nanoseconds);
            }
            gl::DeleteQueries(1, &query);
        }
        (ready != 0).then(|| Duration::from_nanos(nanoseconds))
    }
}
