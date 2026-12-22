use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    {
        let mut t = Deal::new(&["The Holodeck"])
            .pool(&["Basilica Stalker"])
            .start(audit);
        t.resolve("The Holodeck");
        t.pick(|a| matches!(a, Action::SelectOutsideSourcePlay { .. }));
        t.pick(|a| matches!(a, Action::AnnounceDisguise { .. }));
        t.finish_payment();
        t.pass();
    }

    {
        let mut t = Deal::new(&["Fblthp, Lost on the Range"])
            .top(&["Omnath, Locus of All"])
            .start(audit);
        t.resolve("Fblthp, Lost on the Range");
        t.pick(|a| {
            matches!(
                a,
                Action::AnnounceLibraryTopPlot {
                    phyrexian_life: Some(_),
                    ..
                }
            )
        });
        t.pick(|a| matches!(a, Action::PayPlot { .. }));
        assert_eq!(t.game().state.players[P0.index()].life, 18);
    }

    plot(audit);
    {
        let mut t = Deal::new(&["Behold the Multiverse"]).start(audit);
        t.pick(|a| matches!(a, Action::AnnounceForetell { .. }));
        assert_eq!(t.game().observe(P0).decision, "foretell_payment");
        t.pick(|a| matches!(a, Action::PayForetell { .. }));
    }
    {
        let mut t = Deal::new(&["The Holodeck"])
            .pool(&["Girder Goons"])
            .start(audit);
        t.resolve("The Holodeck");
        t.pick(|a| matches!(a, Action::SelectOutsideSourcePlay { .. }));
        t.pick(|a| matches!(a, Action::AnnounceBlitzWithOrigin { .. }));
        t.finish_payment();
        t.pass();
    }

    rooms(audit);
    library(audit);
    crew(audit);
    {
        let name = "Basilica Stalker";
        let mut t = Deal::new(&[name]).start(audit);
        t.act(Action::AnnounceDisguise { card: t.id(name) });
        t.pay();
        t.pass();
        t.pick(|a| matches!(a, Action::BeginFaceUp { .. }));
        t.pick(|a| matches!(a, Action::PayFaceUp { .. }));
    }
    {
        let name = "Polukranos Reborn";
        let mut t = Deal::new(&[name]).start(audit);
        t.resolve(name);
        t.announce_ability(name, 0);
        t.first(K::ActivationCost);
        t.pay();
    }
    {
        let mut t = Deal::new(&["Bushwhack"]).start(audit);
        t.announce("Bushwhack");
        t.first(K::Modes);
    }
}

fn plot(audit: &mut Audit) {
    const PLOT: CardRules = CardRules {
        static_groups: &[
            StaticAbilityGroup {
                line: 0,
                first_layer: AbilityLayer::Rule,
                fragments: &[StaticAbilityFragment::LookAtLibraryTop],
            },
            StaticAbilityGroup {
                line: 1,
                first_layer: AbilityLayer::Ability,
                fragments: &[StaticAbilityFragment::PlotFromLibraryTop],
            },
        ],
        ..opener(2, 2)
    };
    let mut t = Deal::new(&["Bear Cub"])
        .top(&["Mind Spring"])
        .rules("Bear Cub", &PLOT)
        .start(audit);
    t.pick(|a| matches!(a, Action::AnnounceLibraryTopPlot { .. }));
    t.act(Action::ChooseX { value: 3 });
    t.pick(|a| matches!(a, Action::PayPlot { .. }));
}

fn rooms(audit: &mut Audit) {
    const UNLOCK: CardRules = spell(&[Instruction::ChooseRoomDoor {
        selection: RoomSelection::Controlled,
        operation: RoomOperation::Unlock,
    }]);
    let name = "Unholy Annex // Ritual Chamber";
    let mut t = Deal::new(&[name, "Opt"]).rules("Opt", &UNLOCK).start(audit);
    t.act(Action::AnnounceRoom {
        card: t.id(name),
        door: RoomDoor::Left,
        flash_surcharge: false,
    });
    t.pay();
    t.pass();
    t.pick(|a| matches!(a, Action::BeginRoomUnlock { .. }));
    t.act(Action::AbortRoomUnlock);
    t.resolve("Opt");
    t.first(K::RoomChoice);
}

fn library(audit: &mut Audit) {
    let source = "Mikey & Don, Party Planners";
    let mut t = Deal::new(&[source, "Vizier of the Menagerie"])
        .top(&["Leonardo, Leader in Blue"])
        .start(audit);
    t.announce(source);
    t.first(K::SpellCost);
    t.pay();
    t.pass();
    t.resolve("Vizier of the Menagerie");
    t.act(Action::AnnounceCast {
        card: t.game().state.players[0].library.last().copied().unwrap(),
    });
    t.act(Action::ChooseLibraryCastPermission { with_counter: true });
}
fn crew(audit: &mut Audit) {
    const BODY: CardRules = opener(4, 4);
    for (name, i) in [("Trained Arynx", 0), ("War Balloon", 1)] {
        let mut t = Deal::new(&[name, "Hill Giant"])
            .rules("Hill Giant", &BODY)
            .start(audit);
        t.resolve(name);
        t.announce_ability(name, i);
        t.pick(|a| {
            matches!(
                a,
                Action::ChooseSaddler { .. } | Action::ChooseCrewer { .. }
            )
        });
        t.pick(|a| matches!(a, Action::FinishSaddle | Action::FinishCrew));
    }
}
