pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ATTACHED_COMBAT_DAMAGE_TO_PLAYER,
        &[
            Instruction::SelectLibraryToExileRemember(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::ExcludingKinds(LAND_KIND),
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::Amount(AmountValue::DamageEventAmount),
                destination: LibraryPickDestination::Exile,
                public: false,
                maximum_mana_value: None,
            }),
            Instruction::CastRememberedExileFree,
        ],
    )],
    activated: &[ActivatedAbility::equip(ManaCost::with_symbols(
        2,
        &[ChoiceColor::Blue],
    ))],
    ..CardRules::EMPTY
};
