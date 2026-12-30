const OPPONENT: TargetPlan = one(TargetRule::OPPONENT);

const fn sacrifice(kinds: u16) -> Instruction {
    Instruction::sacrifice(
        PlayerSet::Targeted,
        SacrificeFilter {
            kinds,
            ..SacrificeFilter::ANY
        },
        1,
    )
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target opponent sacrifices a creature of their choice.",
            targets: OPPONENT,
            program: &[sacrifice(CREATURE_KIND)],
        },
        SpellMode {
            text: "Target opponent sacrifices an enchantment of their choice.",
            targets: OPPONENT,
            program: &[sacrifice(ENCHANTMENT_KIND)],
        },
    ]),
    ..CardRules::EMPTY
};
