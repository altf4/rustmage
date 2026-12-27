// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: 1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::ReturnGraveyardTargetsWithTemporaryStatsHasteAndDelayedSacrifice(Stats {
                power: 2,
                toughness: 0,
            }),
        ],
    ),
    ..CardRules::EMPTY
};
