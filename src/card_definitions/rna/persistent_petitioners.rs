const PLAYER: TargetPlan = one(TargetRule::PLAYER);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    deck_limit: None,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(1)),
            PLAYER,
            &[Instruction::mill(PlayerSet::Targeted, 1)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::TapPermanents(4),
                    filter: SacrificeFilter {
                        subtype: Some("Advisor"),
                        ..SacrificeFilter::ANY
                    },
                }),
                ..ActivationCost::ZERO
            },
            PLAYER,
            &[Instruction::mill(PlayerSet::Targeted, 12)],
        ),
    ],
    ..CardRules::EMPTY
};
