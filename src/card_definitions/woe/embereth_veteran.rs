pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(1)).with_self_sacrifice(),
        one(TargetRule::OTHER_CREATURE),
        &[Instruction::CreateRole {
            token: Card(5275),
            subject: Subject::Targets,
        }],
    )],
    ..CardRules::EMPTY
};
