const GIANT_DISCOUNT: Instruction = Instruction::ReduceNextSubtypeSpellCostThisTurn {
    subtype: "Giant",
    amount: 2,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::scry(2)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[
                Instruction::draw(1),
                Instruction::MayRevealHandSubtype {
                    subtype: "Giant",
                    skip: 1,
                },
                Instruction::Reflexive { ability: 3 },
            ],
        ),
        TriggeredAbility::untargeted(TriggerCondition::Chapter { number: 3 }, &[GIANT_DISCOUNT]),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::Union(&[
                TargetRule::OPPONENT,
                TargetRule::PLANESWALKER,
            ])),
            program: &[Instruction::damage(2)],
        },
    ],
    ..CardRules::EMPTY
};
