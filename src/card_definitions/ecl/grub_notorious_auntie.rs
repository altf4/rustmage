// Blight and copying resolve together; the copied sacrifice ability is intrinsic.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::MENACE,
    deck_limit: None,
    triggers: &[
        TriggeredAbility::attacks(&[Instruction::MayBlightCopyAttacking]),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_FIRST_MAIN,
            &[
                Instruction::MayPayMana {
                    cost: ManaCost::with_symbols(0, &[ChoiceColor::Black]),
                    skip: 1,
                },
                Instruction::TransformSource,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
