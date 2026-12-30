pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object(ObjectTarget {
            other: true,
            ..ObjectTarget::ANY
        })),
        program: &[Instruction::GrantKeywordsWhileSourceControlled(
            Keywords::INDESTRUCTIBLE,
        )],
    }],
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &ChoiceColor::ALL)),
        &[Instruction::grow(Subject::Source, 5, 5)],
    )],
    ..CardRules::EMPTY
};
