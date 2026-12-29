pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::may_sacrifice(SacrificeFilter::ARTIFACT_OR_CREATURE, 1),
            Instruction::draw(2),
        ],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(2744)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
