pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AdditionalTriggers {
            scope: AdditionalTriggerScope::ControlledPermanentCreatureDeath,
            condition: StatValue::Fixed(1),
        }],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileGraveyardCards(3),
                filter: SacrificeFilter::CREATURE,
            }),
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black; 2]))
        },
        &[
            Instruction::PhyrexianActivationCost(ChoiceColor::Black),
            Instruction::PhyrexianActivationCost(ChoiceColor::Black),
            Instruction::put_counters(Subject::Source, CounterKind::Indestructible, 1),
        ],
    )],
    ..CardRules::EMPTY
};
