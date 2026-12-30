pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            1,
            TargetRule::your_permanent(CREATURE_KIND | ARTIFACT_KIND | ENCHANTMENT_KIND),
        ),
        &[
            Instruction::BlinkImmediately {
                counter: None,
                tapped: false,
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
