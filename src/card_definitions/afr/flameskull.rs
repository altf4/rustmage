pub(in crate::cards) const RULES: CardRules = CardRules {
    keywords: Keywords::FLYING.union(Keywords::CANT_BLOCK),
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileDepartedSourceRememberOrSkip(2),
            Instruction::AppendTopLibraryToRememberedExile {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
            },
            Instruction::GrantLimitedExilePlays {
                limit: 1,
                next_turn: true,
                life_instead_of_mana: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};
