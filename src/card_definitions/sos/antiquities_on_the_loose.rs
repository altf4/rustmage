// Direct typed Oracle/XMage behavior; full printed obligations pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card::SosSpiritToken, 2),
            Instruction::IfCastFromNonHand { skip: 1 },
            Instruction::put_group_counters(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    subtype: Some("Spirit"),
                    ..BattlefieldFilter::YOURS
                }]),
                CounterKind::PlusOne,
                1,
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
