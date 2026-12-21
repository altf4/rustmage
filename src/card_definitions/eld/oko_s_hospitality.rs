const THREE: ResolvedStatValue = ResolvedStatValue::Stat(StatValue::Fixed(3));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SetPermanentGroupBaseStats {
                filters: &[BattlefieldFilter {
                    kinds: 1,
                    relation: 0,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                exclude_source: false,
                power: Some(THREE),
                toughness: Some(THREE),
            },
            Instruction::SearchLibraryAndOrGraveyardToHand(SearchFilter::Name(
                "Oko, the Trickster",
            )),
        ],
    ),
    ..CardRules::EMPTY
};
