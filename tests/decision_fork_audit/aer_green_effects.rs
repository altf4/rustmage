use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    combat_prevention(audit);
    bounded_counter_transfer(audit);
}

fn combat_prevention(audit: &mut Audit) {
    const AID: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::RememberAnyPermanents,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        kinds: 1,
                        artifact_enchantment_or_token: false,
                        keywords: Keywords::NONE,
                        source_only: false,
                        nonland: false,
                        other: false,
                        tokens: None,
                        subtype: None,
                    },
                    amount: 1,
                    optional_skip: None,
                },
                Instruction::PreventCombatDamageFromRememberedPermanents,
            ],
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        }],
        ..CardRules::EMPTY
    };

    let mut t = Deal::new(&["Mind Stone", "Grizzly Bears", "Hill Giant"])
        .rules("Mind Stone", &AID)
        .start(audit);
    t.resolve("Grizzly Bears");
    t.resolve("Hill Giant");
    t.resolve("Mind Stone");
    t.activate("Mind Stone", 0);
    t.pass();
    assert_eq!(t.kind(), K::EffectChoice);
    let dealer = t.game().object_ref(t.id("Grizzly Bears"));
    let choice = t.game().observe(P0).effect_choice.unwrap();
    assert_eq!(choice.candidates.len(), 2);
    assert!(!choice.optional);
    t.act(Action::ChooseEffectObject { object: dealer });
}

fn bounded_counter_transfer(audit: &mut Audit) {
    const BANDAR: CardRules = CardRules {
        effect: Effect::Creature(0, 0),
        enters: InitialCounters {
            plus_one: 2,
            ..CardRules::EMPTY.enters
        },
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: -1,
                other: true,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            })),
            program: &[Instruction::ChooseAmountToMoveCountersFromSource(
                CounterKind::PlusOne,
            )],
        }],
        ..CardRules::EMPTY
    };
    let mut trial = Deal::new(&["Grizzly Bears", "Hill Giant"])
        .rules("Grizzly Bears", &BANDAR)
        .start(audit);
    trial.resolve("Hill Giant");
    trial.resolve("Grizzly Bears");
    trial.until(K::Targets);
    trial.target_card("Hill Giant");
    trial.pass();
    assert_eq!(trial.kind(), K::SourceCounterAmount);
    let hint = trial.game().observe(P0).source_counter_choice.unwrap();
    assert_eq!((hint.minimum, hint.maximum), (0, 2));
    assert_eq!(
        hint.source,
        trial.game().object_ref(trial.id("Grizzly Bears"))
    );
    trial.reject(Action::ChooseSourceCounterAmount { amount: 3 });
    trial.act(Action::ChooseSourceCounterAmount { amount: 1 });
    assert_eq!(
        trial
            .game()
            .counter_count(trial.id("Hill Giant"), CounterKind::PlusOne),
        1
    );
}
