pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTargeted {
            relation: CastRelation::Any,
            spells_only: true,
        },
        &[Instruction::SacrificeSource],
    )],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            exile_self: true,
            ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue]))
        },
        ..rustmage_card_types::engine::embalm::TEMPLATE
    }],
    ..CardRules::EMPTY
};
