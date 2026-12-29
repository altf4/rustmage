pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::grow(Subject::Targets, -3, -3)],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
        &[Instruction::RequireSubjectBlocked {
            subject: Subject::Source,
        }],
    )],
    ..CardRules::EMPTY
};
