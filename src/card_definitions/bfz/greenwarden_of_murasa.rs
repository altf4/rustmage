pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::in_your_graveyard(0)),
            program: &[Instruction::may(1), Instruction::RETURN_TO_HAND],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::in_your_graveyard(0)),
            program: &[
                Instruction::MayExileDepartedSource { skip: 2 },
                Instruction::ExileGraveyardArrival {
                    from: TriggerObject::Source,
                    result: ArrivalExile::RememberOrSkip(1),
                },
                Instruction::RETURN_TO_HAND,
            ],
        },
    ],
    ..CardRules::EMPTY
};
