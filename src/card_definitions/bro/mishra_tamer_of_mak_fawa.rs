pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::Ward),
        targets: TargetPlan::NONE,
        program: &[Instruction::CounterRelatedUnlessSacrifice(1)],
    }],
    activated: &[ActivatedAbility::unearth(ManaCost {
        generic: 1,
        colored: [0, 0, 1, 1, 0, 0],
    })],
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
