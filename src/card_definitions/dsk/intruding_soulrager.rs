// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::VIGILANCE,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                subtype: Some("Room"),
                ..SacrificeFilter::ANY
            })),
            ..ActivationCost::TAP
        },
        &[
            Instruction::damage_players(PlayerSet::Opponent, 2),
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};
