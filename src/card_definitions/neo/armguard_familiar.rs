const WARD: &[Instruction] = &[Instruction::counter_unless_pay::<2>(
    CounterSubject::Related,
)];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &ActivatedAbility::reconfigure(generic(4)),
    triggers: &[
        TriggeredAbility::untargeted(TriggerCondition::Ward, WARD),
        TriggeredAbility::untargeted(TriggerCondition::Granted(&TriggerCondition::Ward), WARD),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(2, 1),
            StaticAbilityFragment::AttachmentTrigger(1),
        ],
    }],
    ..CardRules::EMPTY
};
