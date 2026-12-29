// Direct typed land mana and animation abilities.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(4)),
            &[
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
                Instruction::may(1),
                Instruction::animate(
                    Subject::Source,
                    &AnimationSpec {
                        artifact: false,
                        creature_types: AnimationCreatureTypes::Named(&["Elemental"]),
                        base: Some((0, 0)),
                        keywords: Keywords::NONE,
                        duration: AnimationDuration::EndOfTurn,
                    },
                ),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
