// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card::from_catalogue_id(5316), 3),
            Instruction::affect_group(
                &[BattlefieldFilter {
                    subtype: Some("Gremlin"),
                    ..BattlefieldFilter::YOURS
                }],
                BattlefieldGroupEffect::Grant(
                    Keywords::MENACE
                        .union(Keywords::LIFELINK)
                        .union(Keywords::HASTE),
                ),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
