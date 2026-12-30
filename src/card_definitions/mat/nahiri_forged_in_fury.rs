const EQUIPMENT_AFFINITY: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::Stat {
        value: StatValue::Count(CountFilter {
            subtype: Some("Equipment"),
            ..CountFilter::controlled(0)
        }),
        factor: 1,
    },
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledEquippedCreatureAttacks,
        &[Instruction::ExileTopLibrary {
            players: PlayerSet::Controller,
            amount: AmountValue::Fixed(1),
            result: LibraryExile::Grant(ExileGrant {
                payment: ExilePayment::FreeForSubtype("Equipment"),
                ..ExileGrant::play(ExileWindow::ThisTurn)
            }),
        }],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(EQUIPMENT_AFFINITY)],
    }],
    ..CardRules::EMPTY
};
