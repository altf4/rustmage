pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    keywords: Keywords::INDESTRUCTIBLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::SourceNoncreatureBelowDevotion {
            colors: colors::BLACK,
            minimum: 5,
        }],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule::YOUR_OTHER_CREATURE_DIES),
        &[Instruction::may_pay_life(2, 1), Instruction::draw(1)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::Sacrifice,
                    any: &[CostMatch::OtherKinds(CREATURE_KIND)],
                },
                filter: SacrificeFilter::OTHER_CREATURE,
            }),
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
        },
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, -2, -1)],
    )],
    ..CardRules::EMPTY
};
