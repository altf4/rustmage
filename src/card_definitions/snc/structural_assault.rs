// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::MoveBattlefield {
                filters: &[BattlefieldFilter {
                    kinds: 16,
                    relation: -1,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                exile: false,
            },
            Instruction::DamagePlayerPermanents {
                players: PlayerSet::Each,
                kinds: 1,
                amount: AmountValue::Stat(
                    StatValue::ArtifactsPutIntoGraveyardsFromBattlefieldThisTurn,
                ),
            },
        ],
    ),
    ..CardRules::EMPTY
};
