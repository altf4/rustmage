const MANA: ManaProduction = ManaProduction::Tagged {
    production: &ManaProduction::SourceColorsWithOtherActivation,
    quality: &ManaQuality::restricted(ManaRestriction::BattlefieldCreatureActivation),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::tap_mana(
            ManaRecipients::Controlled(CREATURE_KIND),
            MANA,
        )],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &ChoiceColor::ALL))
        },
        &[
            Instruction::mill(PlayerSet::Controller, 5),
            Instruction::SelectMilled(MilledSelectionSpec {
                filter: MilledFilter::CreatureWithNonmanaActivation,
                count: MilledCount::All,
                destination: MilledDestination::Hand,
            }),
        ],
    )],
    ..CardRules::EMPTY
};
