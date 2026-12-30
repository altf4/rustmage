// Typed implementation from the pinned Oracle and XMage sources.
const OPPONENT: TargetPlan = one(TargetRule::OPPONENT);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Reveal an opponent's hand and choose a creature, enchantment, or planeswalker card to discard",
            targets: OPPONENT,
            program: &[Instruction::RevealTargetHandMayDiscard {
                kinds: CREATURE_KIND | ENCHANTMENT_KIND | PLANESWALKER_KIND,
                skip_if_chosen: 0,
            }],
        },
        SpellMode {
            text: "Target opponent sacrifices an enchantment",
            targets: OPPONENT,
            program: &[Instruction::sacrifice(
                PlayerSet::Targeted,
                SacrificeFilter {
                    kinds: ENCHANTMENT_KIND,
                    ..SacrificeFilter::ANY
                },
                1,
            )],
        },
    ]),
    ..CardRules::EMPTY
};
