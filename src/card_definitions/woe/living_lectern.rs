pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(generic(1))
            },
            TargetPlan::up_to(1, TargetRule::OTHER_CREATURE_YOU_CONTROL),
            &[
                Instruction::draw(1),
                Instruction::CreateRole {
                    token: Card(5321),
                    subject: Subject::Targets,
                },
            ],
        )
    }],
    ..CardRules::EMPTY
};
