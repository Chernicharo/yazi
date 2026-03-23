use anyhow::Result;
use yazi_emulator::EMULATOR;
use yazi_macro::{render, succ};
use yazi_parser::app::ThemeOpt;
use yazi_shared::data::Data;

use crate::{Actor, Ctx};

pub struct Theme;

impl Actor for Theme {
	type Options = ThemeOpt;

	const NAME: &str = "theme";

	fn act(_cx: &mut Ctx, opt: Self::Options) -> Result<Data> {
		yazi_config::reload_flavor(&opt.name, EMULATOR.light)?;
		render!();
		succ!();
	}
}
