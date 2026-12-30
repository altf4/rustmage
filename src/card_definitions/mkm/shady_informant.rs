pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::Any),
        program: &[Instruction::damage(2)],
    }],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec {
            mana: ManaCost::with_symbols(2, &[ChoiceColor::Black; 2]),
            alternatives: &[
                ManaCost::with_symbols(2, &[ChoiceColor::Black, ChoiceColor::Red]),
                ManaCost::with_symbols(2, &[ChoiceColor::Red; 2]),
            ],
            modifier: DisguiseCostModifier::None,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
