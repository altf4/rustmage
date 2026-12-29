const BONUS: Stats = Stats {
    power: 3,
    toughness: 3,
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::AttachmentStats(BONUS),
        StaticAbilityFragment::AttachmentTrigger(0),
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::Ward),
        &[Instruction::counter_unless_pay::<1>(
            CounterSubject::Related,
        )],
    )],
    activated: &[ActivatedAbility::equip(generic(3))],
    static_groups: GROUPS,
    extras: &CardExtras {
        activation_other_subtype_discounts: &[(0, "Equipment")],
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
