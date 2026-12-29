// Direct typed behavior; complete Oracle body and pinned XMage sources reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(3),
            Instruction::DiscardOneMatchingOr {
                filter: SearchFilter::Creature,
                otherwise: 2,
            },
        ],
    ),
    ..CardRules::EMPTY
};
