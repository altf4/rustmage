pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTransforms,
        &[Instruction::AddRetainedManaScaled {
            color: 3,
            amount: AmountValue::Fixed(2),
            retention: ManaRetention::Turn,
        }],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red; 2])),
        one(TargetRule::OTHER_CREATURE),
        &[
            Instruction::grow(Subject::Source, 1, 0),
            Instruction::grow(Subject::Targets, 1, 0),
        ],
    )],
    ..CardRules::EMPTY
};
