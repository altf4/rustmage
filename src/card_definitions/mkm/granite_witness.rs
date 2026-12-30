pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTurnedFaceUp,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::may(1), Instruction::TapOrUntap],
    }],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec {
            mana: ManaCost::with_symbols(0, &[ChoiceColor::White; 2]),
            alternatives: &[
                ManaCost::with_symbols(0, &[ChoiceColor::White, ChoiceColor::Blue]),
                ManaCost::with_symbols(0, &[ChoiceColor::Blue; 2]),
            ],
            modifier: DisguiseCostModifier::None,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
