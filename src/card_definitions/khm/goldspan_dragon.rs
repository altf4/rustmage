pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    triggers: &[
        TriggeredAbility::attacks(&[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfTargeted {
                relation: CastRelation::Any,
                spells_only: true,
            },
            &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledSubtypeActivation {
            subtype: "Treasure",
            ability: 0,
        }],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::TAP
        },
        &[Instruction::AddMana(ManaProduction::any_color(2))],
    )],
    ..CardRules::EMPTY
};
