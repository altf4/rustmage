// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: 1,
            max_mana: 2,
            ..ObjectTarget::ANY
        })),
        &[
            Instruction::Destroy,
            Instruction::IfBlighted { skip: 1 },
            Instruction::gain_life(2),
        ],
    ),
    extras: &CardExtras {
        blight: Some(BlightSpec {
            amount: 1,
            normal_modes: 0,
            paid_modes: 0,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
