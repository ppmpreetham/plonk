use super::{
    error::DeskError,
    platform::{list_apps, start_app},
};

#[derive(Debug, Default)]
pub struct Apps {
    list: String,
}

fn rank(name: &str, wanted: &str) -> Option<usize> {
    let name = name.to_lowercase();
    if name == wanted {
        Some(0)
    } else if name.starts_with(wanted) {
        Some(1)
    } else if name.split_whitespace().any(|word| word == wanted) {
        Some(2)
    } else {
        name.contains(wanted).then_some(3)
    }
}

fn find<'l>(list: &'l str, wanted: &str) -> Option<&'l str> {
    let wanted = wanted.trim().to_lowercase();
    list.lines()
        .filter_map(|line| line.split_once('\t'))
        .filter_map(|(name, id)| Some(((rank(name.trim(), &wanted)?, name.len()), id.trim())))
        .min_by_key(|(rank, _)| *rank)
        .map(|(_, id)| id)
}

impl Apps {
    pub fn launch(&mut self, name: &str) -> Result<(), DeskError> {
        if find(&self.list, name).is_none() {
            self.list = list_apps()?;
        }
        find(&self.list, name)
            .ok_or_else(|| DeskError::NoApp(name.into()))
            .and_then(|id| Ok(start_app(id)?))
    }
}

#[cfg(test)]
mod tests {
    use super::find;

    const LIST: &str = "Visual Studio Code\tcode\nVisual Studio Installer\tinst\nCalculator\tcalc!App\nGoogle Chrome\tchrome\nCode Writer\twriter\n";

    #[test]
    fn the_nearest_name_wins() {
        assert_eq!(find(LIST, "calculator"), Some("calc!App"));
        assert_eq!(find(LIST, "Visual Studio Code"), Some("code"));
        assert_eq!(find(LIST, "chrome"), Some("chrome"));
        assert_eq!(find(LIST, "code"), Some("writer"));
        assert_eq!(find(LIST, "photoshop"), None);
    }
}
