// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Object {
                zone: TargetZone::Battlefield,
                relation: -1,
                kinds: 1 | 16 | PLANESWALKER_KIND as u8,
                nonland: false,
                other: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            TargetRule::Player {
                opponent_only: true,
            },
        ])),
        &[Instruction::RemoveUpToTargetCounters(5)],
    ),
    ..CardRules::EMPTY
};
