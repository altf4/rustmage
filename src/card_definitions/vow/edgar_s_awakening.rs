pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[Instruction::return_targets(ReturnSpec::OWNER)],
    ),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfDiscarded,
            &[
                Instruction::MayPayMana {
                    cost: ManaCost::with_symbols(0, &[ChoiceColor::Black]),
                    skip: 1,
                },
                Instruction::Reflexive { ability: 1 },
            ],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ],
    ..CardRules::EMPTY
};
