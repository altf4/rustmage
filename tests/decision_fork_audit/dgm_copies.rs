//! A paid source departure and duplicate copiable upkeep triggers.
use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    const AURA: CardRules = CardRules {
        effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE))),
        aura: Some(AuraSpec::CREATURE),
        activated: &[ActivatedAbility::untargeted(
            ActivationCost::return_source(ManaCost::with_symbols(
                1,
                &[ChoiceColor::Green, ChoiceColor::Blue],
            )),
            &[Instruction::put_counters(
                Subject::Attached,
                CounterKind::PlusOne,
                2,
            )],
        )],
        ..CardRules::EMPTY
    };
    {
        let mut t = Deal::new(&["Grizzly Bears", "Dark Favor"])
            .rules("Dark Favor", &AURA)
            .start(audit);
        let host = t.id("Grizzly Bears");
        let aura = t.id("Dark Favor");
        t.resolve("Grizzly Bears");
        t.announce("Dark Favor");
        t.target_card("Grizzly Bears");
        t.finish_payment();
        t.pass();
        t.announce_ability("Dark Favor", 0);
        assert_eq!(t.kind(), K::AdditionalCost);
        let object = t.game().object_ref(aura);
        t.act(Action::ChooseAdditionalCost { object });
        t.pay();
        assert_eq!(t.game().object_view(aura).zone, Zone::Hand);
        assert_eq!(
            t.game().state.stack[0].source_attachment,
            Some(t.game().object_ref(host))
        );
        t.pass();
        assert_eq!(t.game().counter_count(host, CounterKind::PlusOne), 2);
    }

    const COPY: CardRules = CardRules {
        effect: Effect::Creature(0, 0),
        extras: &CardExtras {
            entry_copy: Some(EntryCopySpec {
                filters: &[BattlefieldFilter::CREATURE],
                optional: true,
            }),
            entry_copy_options: Some(&EntryCopyOptions {
                source: EntryCopySource::BattlefieldWithTrigger { ability: 0 },
                ..EntryCopyOptions::DEFAULT
            }),
            ..CardExtras::EMPTY
        },
        triggers: &[TriggeredAbility::COPY_EACH_UPKEEP_IF_NONTOKEN],
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Bear Cub", "Hill Giant", "Clone"])
        .rules("Hill Giant", &COPY)
        .rules("Clone", &COPY)
        .start(audit);
    let first = t.id("Hill Giant");
    let second = t.id("Clone");
    let model = t.id("Bear Cub");
    t.resolve("Bear Cub");
    for (name, donor) in [("Hill Giant", model), ("Clone", first)] {
        t.resolve(name);
        assert_eq!(t.kind(), K::EntryCopy);
        let object = Some(t.game().object_ref(donor));
        t.act(Action::ChooseEntryCopy { object });
    }
    let templates = t.game().object_view(second).copied_triggers.unwrap();
    assert_eq!(templates.templates().len(), 2);
    assert_eq!(templates.templates()[0].definition, named("Hill Giant"));
    assert_eq!(templates.templates()[1].definition, named("Clone"));
    t.until(K::OrderTriggers);
    while t.kind() == K::OrderTriggers {
        t.pick(|a| matches!(a, Action::PutTrigger { .. }));
    }
    assert_eq!(t.game().state.stack.len(), 3);
    for _ in 0..3 {
        t.pass();
    }
    assert_eq!(t.game().controlled_token_ids(P0).count(), 3);
}
