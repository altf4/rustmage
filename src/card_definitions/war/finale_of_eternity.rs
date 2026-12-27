// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::ToughnessAtMostX {
                base: &TargetRule::Creature,
                x: None,
            },
            min: 0,
            max: 3,
        }),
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
