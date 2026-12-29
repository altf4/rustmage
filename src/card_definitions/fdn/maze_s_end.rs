// Complete pinned Oracle/XMage body; return is a paid cost before priority.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ReturnToHand,
                    filter: SacrificeFilter::SOURCE,
                }),
                tap: true,
                ..ActivationCost::mana(generic(3))
            },
            &[
                Instruction::search(SearchSpec::to_battlefield(
                    SearchFilter::Subtype("Gate"),
                    1,
                    false,
                )),
                Instruction::WinIfDistinctSubtypeNames {
                    subtype: "Gate",
                    minimum: 10,
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};
