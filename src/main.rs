use std::io::{self, pipe};
use std::process::Stdio;
use tokio::process::Command;
use command_fds::{CommandFdExt, FdMapping};

#[tokio::main]
async fn main() -> io::Result<()> {
    let (house_maintainer_rx, player_interface_wx) = pipe()?;
    let (player_interface_rx, house_maintainer_wx) = pipe()?;

    let house_path = std::env::current_exe()?
        .with_file_name("HouseServerMaintainer");

    let mut house = Command::new(house_path)
        .stdin(Stdio::from(house_maintainer_rx))
        .stdout(Stdio::from(house_maintainer_wx))
        .stderr(Stdio::inherit())
        .spawn()?;

    let mut player = {
        let mut command = Command::new("python3");

        command.arg("-u")
            .arg("src/player/PlayerInterface.py")
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit());

        command.as_std_mut()
            .fd_mappings(vec![
                FdMapping {
                    parent_fd: player_interface_rx.into(),
                    child_fd: 3,
                },
                FdMapping {
                    parent_fd: player_interface_wx.into(),
                    child_fd: 4,
                },
            ])
            .map_err(|_| io::Error::other("FD mapping collision"))?;

        command.spawn()?
    };
    tokio::try_join!(player.wait(), house.wait())?;

    Ok(())
}