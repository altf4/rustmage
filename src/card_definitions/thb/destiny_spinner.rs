pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledSpellsUncounterable(1 | 32)],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green])),
        one(TargetRule::your_permanent(LAND_KIND)),
        &[Instruction::ChangeForm {
            subject: Subject::Targets,
            mode: AnimationTypeMode::AddCreature,
            spec: &AnimationSpec {
                creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
                ..AnimationSpec::UNTIL_END_OF_TURN
            },
            colors: None,
            base_size: Some(AmountValue::Stat(StatValue::Count(
                CountFilter::controlled(ENCHANTMENT_KIND),
            ))),
        }],
    )],
    ..CardRules::EMPTY
};
