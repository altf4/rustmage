const TICK: &[Instruction] = &[Instruction::put_counters(
    Subject::Source,
    CounterKind::Hour,
    1,
)];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_BLUE,
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue])),
            TICK,
        ),
    ],
    triggers: &[
        TriggeredAbility::untargeted(TriggerCondition::EACH_UPKEEP, TICK),
        TriggeredAbility::untargeted(
            TriggerCondition::CounterThresholdCrossed {
                kind: CounterKind::Hour,
                threshold: 12,
            },
            &[
                Instruction::ShuffleHandAndGraveyardThenDraw {
                    players: PlayerSet::Controller,
                    amount: 7,
                },
                Instruction::ExileBattlefieldSource,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
