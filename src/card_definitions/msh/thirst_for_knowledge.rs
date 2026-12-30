// Draw first; optional artifact payment skips the ordinary two-card fallback.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(3),
            Instruction::DiscardOneMatchingOr {
                filter: SearchFilter::Artifact,
                otherwise: 2,
            },
        ],
    ),
    ..CardRules::EMPTY
};
