use super::*;

const COST: ManaCost = ManaCost::with_symbols(1, &[ChoiceColor::Green]);
const MEGAMORPH: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: COST,
            megamorph: true,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const MANIFEST: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::ManifestLibraryTop]),
    ..CardRules::EMPTY
};

pub(super) fn exercise(audit: &mut Audit) {
    reveal_morph(audit);
    for megamorph in [false, true] {
        let mut t = Deal::new(&["Opt"])
            .rules("Opt", &MANIFEST)
            .rules("Grizzly Bears", &MEGAMORPH)
            .top(&["Grizzly Bears"])
            .start(audit);
        t.resolve("Opt");
        let face = t.game().observe(P1).face_down_permanents[0];
        let object = face.object;
        assert_eq!(face.underlying, None);
        assert_eq!(
            t.game().observe(P0).face_down_permanents[0].underlying,
            Some(named("Grizzly Bears")),
        );
        let printed = Action::BeginFaceUp { object, cost: COST };
        let mega = Action::BeginMorphFaceUp { object, cost: COST };
        for action in [&printed, &mega] {
            assert!(t.game().legal_actions().contains(action));
        }
        t.act(if megamorph { mega } else { printed });
        assert_eq!(t.kind(), K::FaceUpPayment);
        assert_eq!(
            t.game().observe(P1).face_down_permanents[0].underlying,
            Some(named("Grizzly Bears")),
        );
        t.pick(|a| matches!(a, Action::PayFaceUp { .. }));
        assert_eq!(
            t.game().counter_count(object.card, CounterKind::PlusOne),
            u64::from(megamorph),
        );
        assert_eq!(t.game().object_ref(object.card), object);
        assert_eq!(
            t.game().object_view(object.card).card,
            named("Grizzly Bears")
        );
    }
}

const REVEAL_MORPH: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    extras: &CardExtras {
        reveal_morph: Some(ChoiceColor::Blue),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn reveal_morph(audit: &mut Audit) {
    let mut t = Deal::new(&["Grizzly Bears", "Opt", "Absorb"])
        .rules("Grizzly Bears", &REVEAL_MORPH)
        .start(audit);
    t.act(Action::AnnounceMorph {
        card: t.id("Grizzly Bears"),
    });
    t.pay();
    t.pass();
    let hidden = t.game().observe(P1);
    let object = hidden.face_down_permanents[0].object;
    assert_eq!(hidden.face_down_permanents[0].underlying, None);
    let chosen = t.game().object_ref(t.id("Absorb"));
    let other = t.game().object_ref(t.id("Opt"));
    for reveal in [chosen, other] {
        let action = Action::TurnFaceUpRevealing { object, reveal };
        assert!(t.game().legal_actions().contains(&action));
        assert!(!hidden.actions.contains(&action));
    }
    t.act(Action::TurnFaceUpRevealing {
        object,
        reveal: chosen,
    });
    assert_eq!(t.kind(), K::Priority);
    assert_eq!(t.game().object_ref(object.card), object);
    assert_eq!(
        t.game().object_view(object.card).card,
        named("Grizzly Bears")
    );
    t.act(Action::Pass);
    let public = t.game().observe(P1);
    assert!(public.known_hand.contains(&chosen));
    assert!(!public.known_hand.contains(&other));
    t.act(Action::Pass);
}
