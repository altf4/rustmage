pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::RequireSubjectCombat {
            subject: Subject::Targets,
            requirement: CombatRequirement::AttackOrBlock,
            duration: CombatRequirementDuration::ThisTurn,
        }],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(2110)),
        cost_alternatives: &[ManaCost::with_symbols(0, &[ChoiceColor::Red])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
