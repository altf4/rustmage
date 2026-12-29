// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[Instruction::create_tokens(Card(5420), 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            exile_self: true,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green]))
        },
        &[Instruction::grant_group(
            BattlefieldGroup::Matching(&[
                BattlefieldFilter {
                    subtype: Some("Forest"),
                    ..BattlefieldFilter::YOURS
                },
                BattlefieldFilter {
                    subtype: Some("Treefolk"),
                    ..BattlefieldFilter::YOURS
                },
            ]),
            Keywords::INDESTRUCTIBLE,
        )],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: true,
            filter: CastFilter::Any,
            amount: SpellReductionAmount::Stat {
                value: StatValue::Count(CountFilter {
                    subtype: Some("Forest"),
                    ..CountFilter::controlled(0)
                }),
                factor: 1,
            },
            turn: CostTurn::Any,
            guard: StepGuard::Always,
        })],
    }],
    ..CardRules::EMPTY
};
