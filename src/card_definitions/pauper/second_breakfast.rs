pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 0,
            max: 2,
        }),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: 2,
                toughness: 1,
            },
            Instruction::create_tokens(Card::from_catalogue_id(5246), 1),
        ],
    ),
    ..CardRules::EMPTY
};
