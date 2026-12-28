// Typed implementation from the pinned Oracle and XMage sources.
const CREATURE: SacrificeFilter = SacrificeFilter::CREATURE;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::sacrifice(PlayerSet::Opponent, CREATURE, 1),
            Instruction::Discard(PlayerSet::Opponent, AmountValue::Fixed(1)),
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(4)),
        ],
    }],
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::SacrificeDiscardOrLife(4),
            filter: CREATURE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
