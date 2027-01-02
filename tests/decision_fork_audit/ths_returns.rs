//! Reconstruct paid sacrifices, delayed public objects and successful entrants.
use super::*;
use rustmage_core::cards::authored::one;

pub(super) fn exercise(audit: &mut Audit) {
    temporary_return_then_sacrifice(audit);
    delayed_attachment(audit);
}

fn temporary_return_then_sacrifice(audit: &mut Audit) {
    const MILL: CardRules = spell(&[Instruction::mill(PlayerSet::Controller, 2)]);
    const SOURCE: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
            },
            one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            &[Instruction::UnearthTarget],
        )],
        ..CardRules::EMPTY
    };
    const REPLACEMENT: CardRules = CardRules {
        extras: &CardExtras {
            opening_hand_battlefield: true,
            zone_replacement: Some(
                ZoneReplacementRule::ExileOpposingNontokenCreatureDeathWithCounter(
                    CounterKind::Egg,
                ),
            ),
            ..CardExtras::EMPTY
        },
        ..opener(3, 3)
    };
    const RETURN: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            &[
                Instruction::ScheduleStepWithTargetsAndSacrifices {
                    step: TriggerStep::Upkeep,
                    relation: CastRelation::You,
                    ability: 0,
                },
                Instruction::ExileResolvingSpell,
            ],
        ),
        extras: &CardExtras {
            additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
            ..CardExtras::EMPTY
        },
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::ReturnDelayedObjectsUnderControl],
        )],
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Consider", "Mind Stone", "Opt"])
        .other(&["Hill Giant"])
        .top(&["Wilt-Leaf Liege", "Archetype of Imagination"])
        .rules("Consider", &MILL)
        .rules("Hill Giant", &REPLACEMENT)
        .rules("Mind Stone", &SOURCE)
        .rules("Opt", &RETURN)
        .start(audit);
    t.resolve("Consider");
    t.resolve("Mind Stone");
    let sacrifice = t.id("Wilt-Leaf Liege");
    let target = t.id("Archetype of Imagination");
    let spell = t.id("Opt");
    t.announce_ability("Mind Stone", 0);
    t.target_card("Wilt-Leaf Liege");
    t.finish_payment();
    t.pass();
    let entrant = t.game().object_ref(sacrifice);
    assert!(t.game().object_view(sacrifice).exile_on_exit);
    t.announce("Opt");
    t.reject(Action::ChooseTarget {
        target: Target::Card(sacrifice),
    });
    t.target_card("Archetype of Imagination");
    if t.game().legal_actions().contains(&Action::FinishTargets) {
        t.act(Action::FinishTargets);
    }
    assert_eq!(t.kind(), K::AdditionalCost);
    t.reject(Action::ChooseAdditionalCost {
        object: t.game().object_ref(target),
    });
    t.act(Action::ChooseAdditionalCost { object: entrant });
    if t.kind() == K::PayCosts {
        t.pay();
    }
    // The temporary return and the opponent's replacement both apply. Finish
    // the suspended payment with the latter and remember the resulting exile.
    assert_eq!(t.kind(), K::ZoneReplacement);
    let effect = ZoneReplacementKind::ExileWithCounter {
        source: t.game().object_ref(t.id("Hill Giant")),
        counter: CounterKind::Egg,
    };
    let view = t.game().observe(P0).zone_replacement_choice.unwrap();
    assert!(view.choices.contains(&ZoneReplacementKind::Exile));
    assert!(view.choices.contains(&effect));
    assert!(t.game().observe(P1).zone_replacement_choice.is_none());
    t.reject(Action::ChooseZoneReplacement {
        effect: ZoneReplacementKind::Prevent,
    });
    t.act(Action::ChooseZoneReplacement { effect });
    assert_eq!(t.game().object_view(sacrifice).zone, Zone::Exile);
    assert_eq!(t.game().counter_count(sacrifice, CounterKind::Egg), 1);
    let exiled = t.game().object_ref(sacrifice);
    assert_ne!(entrant, exiled);
    for player in [P0, P1] {
        let public = t.game().observe(player);
        assert!(public.stack[0].reflexive_action_objects().eq([exiled]));
    }
    t.pass();
    assert_eq!(t.game().object_view(spell).zone, Zone::Exile);
    t.main_phase(2);
    assert_eq!(t.game().object_ref(sacrifice), exiled);
    assert_eq!(t.game().object_view(target).zone, Zone::Graveyard);
    // The providers arrive in one batch and require a real timestamp order.
    t.until(K::EntryTimestamp);
    assert_eq!(t.game().state.step, Step::Upkeep);
    assert_eq!(t.game().actor(), Some(P0));
    t.first(K::EntryTimestamp);
    for card in [sacrifice, target] {
        assert!(t.game().on_battlefield(card));
        assert_eq!(t.game().object_view(card).controller, P0);
    }
    assert_ne!(t.game().object_ref(sacrifice), exiled);
    assert_eq!(t.game().counter_count(sacrifice, CounterKind::Egg), 0);
    assert!(!t.game().object_view(sacrifice).exile_on_exit);
}

fn delayed_attachment(audit: &mut Audit) {
    const AURA: CardRules = CardRules {
        effect: Effect::Aura(one(TargetRule::CREATURE)),
        aura: Some(AuraSpec::CREATURE),
        triggers: &[
            TriggeredAbility::on_departure(
                DepartureRule::ENCHANTED_PERMANENT_DIES,
                &[
                    Instruction::CaptureEntryResult,
                    Instruction::ReturnEventCard(ReturnSpec::OWNER),
                    Instruction::ScheduleNextEndStepWithEntryAndDepartedSource { ability: 1 },
                ],
            ),
            TriggeredAbility::untargeted(
                TriggerCondition::Reflexive,
                &[Instruction::ReturnDelayedSourceAttachedToEntry],
            ),
        ],
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Bear Cub", "Witness Protection", "Shock"])
        .rules("Witness Protection", &AURA)
        .start(audit);
    let aura = t.id("Witness Protection");
    let bear = t.id("Bear Cub");
    t.resolve("Bear Cub");
    let original = t.game().object_ref(bear);
    t.cast("Witness Protection", Some(Target::Card(bear)));
    t.pass();
    assert_eq!(t.game().object_view(aura).attached_to, Some(original));
    t.cast("Shock", Some(Target::Card(bear)));
    t.pass();
    assert_eq!(t.game().object_view(aura).zone, Zone::Graveyard);
    assert_eq!(t.game().object_view(bear).zone, Zone::Graveyard);
    let departed = t.game().object_ref(aura);
    t.pass();
    let entrant = t.game().object_ref(bear);
    assert_ne!(entrant, original);
    assert!(t.game().on_battlefield(bear));
    assert_eq!(t.game().object_ref(aura), departed);
    t.main_phase(2);
    assert_ne!(t.game().object_ref(aura), departed);
    assert!(t.game().on_battlefield(aura));
    assert_eq!(t.game().object_view(aura).attached_to, Some(entrant));
}
