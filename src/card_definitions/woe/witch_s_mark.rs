pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(1, TargetRule::YOUR_CREATURE),
        &[
            Instruction::may_discard(1, 1),
            Instruction::draw(2),
            Instruction::CreateRole {
                token: Card(5248),
                subject: Subject::Targets,
            },
        ],
    ),
    ..CardRules::EMPTY
};
