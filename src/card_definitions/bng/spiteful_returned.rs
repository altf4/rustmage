const DRAIN: &[Instruction] = &[Instruction::LoseLife(
    PlayerSet::EventPlayer,
    AmountValue::Fixed(2),
)];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility::untargeted(TriggerCondition::SelfAttacksDefendingPlayer, DRAIN),
        TriggeredAbility::untargeted(TriggerCondition::AttachedAttacks, DRAIN),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(1, 1)],
    }],
    extras: &CardExtras {
        bestow: Some((
            Card(19689),
            ManaCost::with_symbols(3, &[ChoiceColor::Black]),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
