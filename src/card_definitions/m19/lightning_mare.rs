// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CannotBeBlockedByCreaturesOfColor(
            1 << ChoiceColor::Blue.index(),
        )],
    }],
    extras: &CardExtras {
        uncounterable: true,
        ..CardExtras::EMPTY
    },

    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
        &[Instruction::grow(Subject::Source, 1, 0)],
    )],
    ..CardRules::EMPTY
};
