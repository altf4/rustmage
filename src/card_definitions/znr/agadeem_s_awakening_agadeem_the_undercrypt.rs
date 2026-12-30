const OWN_CREATURES: TargetRule = TargetRule::in_your_graveyard(CREATURE_KIND);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            usize::MAX,
            TargetRule::ManaValueAtMost {
                base: &TargetRule::Grouped {
                    base: &OWN_CREATURES,
                    constraint: TargetGroupConstraint::DistinctManaValues,
                },
                amount: AmountValue::ChosenX,
                maximum: None,
            },
        ),
        &[Instruction::return_targets(ReturnSpec::OWNER)],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
