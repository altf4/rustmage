// Direct typed Oracle behavior; full pinned XMage source and dependencies reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Discarded {
            relation: CastRelation::Opponent,
            one_or_more: false,
        },
        &[Instruction::ExileDiscardedWithStash],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ForeignStashPlay],
    }],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Black]))
            },
            &[Instruction::discard_from(
                PlayerSet::Opponent,
                AmountValue::Fixed(1),
            )],
        )
    }],
    ..CardRules::EMPTY
};
