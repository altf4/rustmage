// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card::from_catalogue_id(5296), 1),
            Instruction::GrowPermanentGroup {
                filters: &[BattlefieldFilter {
                    kinds: 1,
                    relation: 1,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                power: -2,
                toughness: 0,
            },
            Instruction::UnsuspectCreatures {
                filter: CreatureFilter::OPPONENTS,
            },
        ],
    ),
    ..CardRules::EMPTY
};
