pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter::OTHER_YOURS.with_subtype("Goblin")],
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule {
            subtypes: &["Goblin"],
            subject: DepartureSubject::SelfOrOtherMatching,
            ..DepartureRule::YOUR_PERMANENT_DIES
        },
        &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
                result: LibraryExile::Remember,
            },
            Instruction::IfRememberedExileMatches {
                filter: LibrarySelectionFilter::AllOf(&[
                    LibrarySelectionFilter::Kinds(CREATURE_KIND),
                    LibrarySelectionFilter::Subtype("Goblin"),
                ]),
                skip: 1,
            },
            Instruction::GrantExiled(ExileGrant::cast(ExileWindow::ThroughNextTurn)),
        ],
    )],
    ..CardRules::EMPTY
};
