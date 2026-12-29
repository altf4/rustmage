// Direct typed Oracle/XMage behavior; full printed obligations pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card::SosSpiritToken, 2),
            Instruction::IfCastFromNonHand { skip: 1 },
            Instruction::affect_group(
                &[BattlefieldFilter {
                    subtype: Some("Spirit"),
                    ..BattlefieldFilter::YOURS
                }],
                BattlefieldGroupEffect::AddCounters {
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::Fixed(1),
                },
            ),
        ],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            colored: [2, 0, 0, 0, 0, 0],
            generic: 4,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
