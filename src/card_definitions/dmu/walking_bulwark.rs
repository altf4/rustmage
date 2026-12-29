pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(generic(2)),
            one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Keyword(Keywords::DEFENDER),
            }),
            &[
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::HASTE,
                },
                Instruction::TargetsAttackWithoutDefenderThisTurn,
                Instruction::TargetsAssignCombatDamageByToughness,
            ],
        )
    }],
    ..CardRules::EMPTY
};
