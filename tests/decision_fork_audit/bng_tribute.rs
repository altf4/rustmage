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
}
