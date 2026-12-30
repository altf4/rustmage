// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    activated: &[
        ActivatedAbility::tap(&[Instruction::draw(1), Instruction::discard(1)]),
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::mana(ManaCost::ZERO),
                one(TargetRule::ManaValueExactly {
                    base: &TargetRule::in_your_graveyard(CREATURE_KIND),
                    amount: AmountValue::ChosenX,
                    value: None,
                }),
                &[
                    Instruction::ActivationX,
                    Instruction::CopySourceFromGraveyardRetainingActivation {
                        blueprint_group: 0,
                        keywords: Keywords::FLYING,
                    },
                ],
            )
        },
    ],
    ..CardRules::EMPTY
};
