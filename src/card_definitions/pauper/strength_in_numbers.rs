pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::TRAMPLE,
            },
            Instruction::GrowScaled {
                subject: Subject::Targets,
                power: 1,
                toughness: 1,
                amount: AmountValue::Stat(StatValue::AllAttackingCreatures),
            },
        ],
    ),
    ..CardRules::EMPTY
};
