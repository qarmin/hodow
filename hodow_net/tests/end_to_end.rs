use std::net::{SocketAddr, TcpListener};
use std::sync::atomic::{AtomicBool, Ordering};

use hodow_net::{Options, Status, loopback, peer, server};

const OPTIONS: Options = Options {
    secs: 1,
    connections: 2,
    packet_size: 1200,
    udp_kbit: 20_000,
};

#[test]
fn loopback_tcp_and_udp_pass() {
    let tcp = loopback::tcp_test(&OPTIONS).unwrap();
    assert_eq!(tcp.status, Status::Passed, "{}", tcp.detail);
    let udp = loopback::udp_test(&OPTIONS).unwrap();
    assert_eq!(udp.status, Status::Passed, "{}", udp.detail);
}

#[test]
fn a_peer_test_against_our_own_server_passes() {
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let bind: SocketAddr = ([127, 0, 0, 1], port).into();
    let stop = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let server = scope.spawn(|| server::run(bind, &stop, &|_| {}));
        std::thread::sleep(std::time::Duration::from_millis(300));
        let run = peer::run(&bind.to_string(), &OPTIONS, &mut |_| {});
        stop.store(true, Ordering::Relaxed);
        server.join().unwrap().unwrap();
        let run = run.unwrap();
        assert_eq!(run.outcomes.len(), 3);
        for outcome in &run.outcomes {
            assert_eq!(outcome.status, Status::Passed, "{}: {}", outcome.name, outcome.detail);
        }
    });
}
