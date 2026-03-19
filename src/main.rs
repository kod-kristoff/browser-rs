// Copyright (C) 2026  Kristoffer Andersson (Rust version)
// Copyright (C) 2023-2026  Lightpanda (Selecy SAS) (Zig version)
//
// Kristoffer Andersson <kod.kristoff@gmail.com> (Rust version)
// Francis Bouvier <francis@lightpanda.io> (Zig version)
// Pierre Tachoire <pierre@lightpanda.io> (Zig version)
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as
// published by the Free Software Foundation, either version 3 of the
// License, or (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

use env_logger::Env;

fn main() {
    env_logger::Builder::from_env(Env::default().default_filter_or("trace")).init();
    if let Err(err) = run() {
        log::error!("{err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), anyhow::Error> {
    log::trace!("run!");
    Ok(())
}
