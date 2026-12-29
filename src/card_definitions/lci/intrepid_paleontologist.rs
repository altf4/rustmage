pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility::battlefield(
            ActivationCost::mana(generic(2)),
            one(TargetRule::graveyard(0, TargetRelation::Any)),
            &[Instruction::EXILE_LINKED],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::LinkedExilePaidCast {
            filter: CastFilter::CreatureSubtype("Dinosaur"),
            entry_counter: Some(CounterKind::Finality),
        }],
    }],
    ..CardRules::EMPTY
};
