const THREE: ResolvedStatValue = ResolvedStatValue::Stat(StatValue::Fixed(3));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SetPermanentGroupBaseStats {
                filters: &[BattlefieldFilter::YOUR_CREATURE],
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
