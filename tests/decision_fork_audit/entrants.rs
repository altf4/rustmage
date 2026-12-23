use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    for (land, kind) in [
        ("Mirage Mesa", K::EntryValue),
        ("Watery Grave", K::EntryLife),
        ("Fortified Beachhead", K::EntryBehold),
    ] {
        let mut t = Deal::new(&[land, "Earth Kingdom Soldier"]).start(audit);
        t.land(land);
        t.first(kind);
    }
    {
        let mut t = Deal::new(&["Spelunking", "Mirage Mesa"]).start(audit);
        t.resolve("Spelunking");
        // Play the land while Spelunking is in effect, through its ETB choice.
        t.pass();
        let mesa = t.id("Mirage Mesa");
        t.pick(|a| matches!(a, Action::PutHandLand { object } if object.card == mesa));
        t.first(K::EntryReplacement);
    }
    {
        let mut t = Deal::new(&["Spider-Punk", "Mirrorhall Mimic"]).start(audit);
        t.resolve("Spider-Punk");
        t.first(K::EntryRiot);
        t.resolve("Mirrorhall Mimic");
        t.pick(|a| matches!(a, Action::ChooseEntryCopy { object: Some(_) }));
    }
    const MILL: CardRules = spell(&[Instruction::Mill(
        PlayerSet::Controller,
        MillAmount::Fixed(2),
    )]);
    {
        let mut t = Deal::new(&["Opt", "Mimeoplasm, Revered One"])
            .rules("Opt", &MILL)
            .top(&["Bear Cub", "Grizzly Bears"])
            .start(audit);
        t.resolve("Opt");
        t.announce("Mimeoplasm, Revered One");
        t.act(Action::ChooseX { value: 1 });
        t.finish_payment();
        t.pass();
        t.first(K::EntryExile);
    }
    {
        let mut t = Deal::new(&["Opt", "Bear Cub", "Superior Spider-Man"])
            .rules("Opt", &MILL)
            .top(&["Visage Bandit", "Waxen Shapethief"])
            .start(audit);
        t.resolve("Opt");
        t.resolve("Bear Cub");
        t.resolve("Superior Spider-Man");
        let bandit = t.game().object_ref(t.id("Visage Bandit"));
        t.act(Action::ChooseEntryCopy {
            object: Some(bandit),
        });
        t.act(Action::ChooseEntryCopy { object: None });
        t.pass();
    }
}
