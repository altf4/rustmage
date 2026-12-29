const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility {
        cost: ActivationCost::mana(generic(2)),
        targets: one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Keyword(Keywords::DEFENDER),
        }),
        program: &[
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
            Instruction::TargetsAttackWithoutDefenderThisTurn,
            Instruction::TargetsAssignCombatDamageByToughness,
        ],
        sorcery: true,
        ..ABILITY
    }],
    ..CardRules::EMPTY
};
