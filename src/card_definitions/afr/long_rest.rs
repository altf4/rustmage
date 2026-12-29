const X: CardExtras = CardExtras {
    x_symbols: 1,
    ..CardExtras::EMPTY
};

const OWN_GRAVE: TargetRule = TargetRule::in_your_graveyard(0);

const fn grave_targets(constraint: TargetGroupConstraint) -> TargetPlan {
    TargetPlan::up_to(
        usize::MAX,
        TargetRule::Grouped {
            base: &OWN_GRAVE,
            constraint,
        },
    )
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        grave_targets(TargetGroupConstraint::DistinctManaValues),
        &[
            Instruction::TargetsExactlyX,
            Instruction::ReturnToHandCounted,
            Instruction::IfAmountAtLeast {
                value: AmountValue::MovedCount,
                minimum: 8,
                skip: 1,
            },
            Instruction::SetPlayersLife {
                players: PlayerSet::Controller,
                value: ResolvedStatValue::StartingLife,
            },
            Instruction::ExileResolvingSpell,
        ],
    ),
    extras: &X,
    ..CardRules::EMPTY
};
