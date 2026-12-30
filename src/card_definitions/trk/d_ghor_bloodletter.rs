// Pinned Oracle and complete XMage class: modal entry affects all other creatures or sacrifices.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode::untargeted(
            "All other creatures get -1/-1 until end of turn.",
            &[Instruction::grow_group(
                BattlefieldGroup::OTHER_CREATURES,
                -1,
                -1,
            )],
        ),
        SpellMode::untargeted(
            "Each player sacrifices a creature of their choice.",
            &[Instruction::sacrifice(
                PlayerSet::Each,
                SacrificeFilter::CREATURE,
                1,
            )],
        ),
    ])])],
    ..CardRules::EMPTY
};
