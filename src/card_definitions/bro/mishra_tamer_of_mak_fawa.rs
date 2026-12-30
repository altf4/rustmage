pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::Ward),
        &[Instruction::CounterRelatedUnlessSacrifice {
            filter: SacrificeFilter::ANY,
            amount: 1,
        }],
    )],
    activated: &[ActivatedAbility::unearth(ManaCost::with_symbols(
        1,
        &[ChoiceColor::Black, ChoiceColor::Red],
    ))],
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ControlledPermanentWard {
                filter: ControlledPermanentFilter::ANY,
                other: false,
                ability: 0,
            }],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::GraveyardArtifactActivation(0)],
        },
    ],
    ..CardRules::EMPTY
};
