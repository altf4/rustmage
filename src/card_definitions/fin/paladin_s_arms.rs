pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::JobSelect { token: Card(5328) }]),
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::Ward),
            &[Instruction::CounterUnlessPayCosts {
                subject: CounterSubject::Related,
                costs: &[ResolutionCost {
                    mana: generic(1),
                    ..ResolutionCost::FREE
                }],
                exile: false,
            }],
        ),
    ],
    activated: &[ActivatedAbility::equip(generic(4))],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedSubtype("Knight"),
            StaticAbilityFragment::attachment_stats(2, 1),
            StaticAbilityFragment::AttachmentTrigger(1),
        ],
    }],
    ..CardRules::EMPTY
};
