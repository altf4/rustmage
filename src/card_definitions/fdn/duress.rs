// Direct typed behavior; paired Oracle and executable XMage sources reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[Instruction::RevealHandDiscard {
            excluded_kinds: CREATURE_KIND | LAND_KIND,
        }],
    ),
    ..CardRules::EMPTY
};
