// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::OPPOSING_CREATURES,
            BattlefieldGroupEffect::Damage {
                amount: AmountValue::ChosenX,
                players: GroupDamagePlayers::BeforePermanents(PlayerSet::Opponent),
                target_amount: 0,
                exile_if_dies: None,
            },
        )],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::BlightXCost,
            filter: SacrificeFilter::CREATURE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
