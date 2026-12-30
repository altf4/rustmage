// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::DamageTargetAndPermanents {
            target_group: 0,
            player_group: 0,
            target_amount: 3,
            permanent_amount: 1,
            kinds: CREATURE_KIND,
            excluded_kinds: 0,
        }],
    ),
    ..CardRules::EMPTY
};
