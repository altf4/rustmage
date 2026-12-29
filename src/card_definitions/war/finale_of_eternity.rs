// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            3,
            TargetRule::ToughnessAtMostX {
                base: &TargetRule::CREATURE,
                x: None,
            },
        ),
        &[
            Instruction::DestroyAllTargets,
            Instruction::IfAmountAtLeast {
                value: AmountValue::ChosenX,
                minimum: 10,
                skip: 1,
            },
            Instruction::ReturnGraveyardCreatures {
                players: PlayerSet::Controller,
                maximum_mana_value: u64::MAX,
            },
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
