pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::mill(PlayerSet::Controller, 3)]),
        TriggeredAbility::dies(&[
            Instruction::MayExileDepartedSource { skip: 1 },
            Instruction::ExileGraveyardArrival {
                from: TriggerObject::Source,
                result: ArrivalExile::Reflexive(2),
            },
        ]),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ],
    ..CardRules::EMPTY
};
