const DISCOUNT: TargetSpellReduction = TargetSpellReduction {
    rule: TargetRule::Filtered {
        base: &TargetRule::Creature,
        predicate: &TargetPredicate::ControllerGraveyardCardsAtLeast(8),
    },
    discount: generic(3),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ManaValueExactly {
            base: &TargetRule::Creature,
            amount: AmountValue::ChosenX,
            value: None,
        }),
        &[Instruction::GainControl {
            subject: Subject::Targets,
            controller: PlayerSet::Controller,
        }],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        target_cost_reduction: Some(&DISCOUNT),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::TargetCostReduction(0, DISCOUNT)],
    }],
    ..CardRules::EMPTY
};
