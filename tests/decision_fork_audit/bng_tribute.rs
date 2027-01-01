use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    const OFFER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        extras: &CardExtras {
            tribute: Some(2),
            ..CardExtras::EMPTY
        },
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersTributeUnpaid,
            &[Instruction::gain_life(2)],
        )],
        ..CardRules::EMPTY
    };
    for pay in [false, true] {
        let mut t = Deal::new(&["Grizzly Bears"])
            .rules("Grizzly Bears", &OFFER)
            .start(audit);
        let id = t.id("Grizzly Bears");
        t.resolve("Grizzly Bears");
        assert_eq!(t.kind(), K::EntryTribute);
        assert_eq!(t.game().actor(), Some(P1));
        let choice = t.game().observe(P1).entry_tribute.unwrap();
        assert_eq!(choice.entrant, Some(t.game().object_ref(id)));
        assert_eq!(choice.counters, 2);
        t.act(Action::ChooseEntryTribute { pay });
        assert_eq!(
            t.game().counter_count(id, CounterKind::PlusOne),
            if pay { 2 } else { 0 }
        );
        if !pay {
            t.pass();
        }
    }

    // The incoming card face is public, its hand slot is private.
    const DEPLOY: CardRules = spell(&[Instruction::DeployHandPermanents]);
    let mut t = Deal::new(&["Opt", "Grizzly Bears", "Bear Cub"])
        .rules("Grizzly Bears", &OFFER)
        .rules("Opt", &DEPLOY)
        .start(audit);
    let object = t.game().object_ref(t.id("Grizzly Bears"));
    t.resolve("Opt");
    t.act(Action::ChooseHandCard {
        object: Some(object),
    });
    t.act(Action::ChooseHandCard { object: None });
    let choice = t.game().observe(P1).entry_tribute.unwrap();
    assert_eq!(choice.card, Card::GrizzlyBears);
    assert!(choice.entrant.is_none());
    t.act(Action::ChooseEntryTribute { pay: true });
    drop(t);
    for tribute_first in [true, false] {
        let mut t = Deal::new(&["Rhythm of the Wild", "Grizzly Bears"])
            .rules("Grizzly Bears", &OFFER)
            .start(audit);
        t.resolve("Rhythm of the Wild");
        let id = t.id("Grizzly Bears");
        t.resolve("Grizzly Bears");
        assert_eq!(t.kind(), K::EntryTributeOrder);
        t.act(Action::ChooseEntryTributeOrder { tribute_first });
        if tribute_first {
            t.act(Action::ChooseEntryTribute { pay: true });
            let observed = t.game().observe(P0).entry_tribute.unwrap();
            assert_eq!((observed.paid, observed.pending_plus_one), (Some(true), 2));
        }
        t.act(Action::ChooseEntryRiot { counter: true });
        if !tribute_first {
            let observed = t.game().observe(P1).entry_tribute.unwrap();
            assert_eq!((observed.paid, observed.pending_plus_one), (None, 1));
            assert!(!observed.riot_haste);
            t.act(Action::ChooseEntryTribute { pay: true });
        }
        assert_eq!(t.game().counter_count(id, CounterKind::PlusOne), 3);
    }
}
