pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::INDESTRUCTIBLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::SourceNoncreatureBelowDevotion {
            colors: colors::BLACK | colors::GREEN,
            minimum: 7,
        }],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(
            0,
            &[ChoiceColor::Black, ChoiceColor::Green],
        )),
        one(TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
        &[
            Instruction::EXILE,
            // In a graveyard the target controller recorded on resolution is its owner.
            Instruction::CreateTokens {
                players: PlayerSet::TargetController,
                token: Card::from_catalogue_id(19575),
                amount: AmountValue::Fixed(1),
                tapped: false,
            },
        ],
    )],
    ..CardRules::EMPTY
};
