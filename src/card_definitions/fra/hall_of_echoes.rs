// Direct Oracle and pinned XMage rules; gated pending validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::battlefield(
            ActivationCost::mana(generic(5)),
            one(TargetRule::YOUR_CREATURE),
            &[
                Instruction::BecomeCopy(InPlaceCopySpec {
                    recipient_group: None,
                    blueprint_group: 0,
                    overrides: crate::engine::CopyOverrides {
                        name: None,
                        legendary: None,
                        kinds: None,
                        types: None,
                        keywords: Keywords::NONE,
                    },
                    add_kinds: 0,
                    base: None,
                    next_turn: false,
                }),
                Instruction::IgnoreLegendRuleThisTurn,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
