pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesBlocked,
        &[
            Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::UNTAP,
            ),
            Instruction::AdditionalCombat,
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            3,
            &[
                ChoiceColor::Red,
                ChoiceColor::Red,
                ChoiceColor::Green,
                ChoiceColor::Green,
            ],
        )),
        &[Instruction::RequireSubjectBlocked {
            subject: Subject::Source,
        }],
    )],
    ..CardRules::EMPTY
};
