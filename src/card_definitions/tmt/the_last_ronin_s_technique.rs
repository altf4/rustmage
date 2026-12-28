// Direct typed behavior from complete pinned Oracle/XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfSneakPaid { skip: 2 },
            Instruction::CreateTokensAttacking {
                token: Card(5491),
                amount: AmountValue::Fixed(3),
                tapped: true,
            },
            Instruction::Skip(1),
            Instruction::create_tokens(Card(5491), 3),
        ],
    ),
    extras: &CardExtras {
        sneak_costs: &[ManaCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 1,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
