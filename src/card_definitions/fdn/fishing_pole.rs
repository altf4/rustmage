// Complete Oracle body authored from the paired pinned XMage source.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentActivation {
            ability: 1,
            tap_attachment: true,
        }],
    }],
    activated: &[
        ActivatedAbility::equip(generic(2)),
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            &[Instruction::PutGrantorCounter(CounterKind::Bait)],
        ),
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AttachedBecomesUntapped,
        &[
            Instruction::RemoveSourceCounterIfAny {
                kind: CounterKind::Bait,
                skip: 1,
            },
            Instruction::create_tokens(Card(5317), 1),
        ],
    )],
    ..CardRules::EMPTY
};
