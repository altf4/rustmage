// Complete printed obligations from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(2)),
            one(TargetRule::CREATURE),
            &[Instruction::cannot_be_blocked(Subject::Targets)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::DiscardMatchingLegendary,
                    filter: SacrificeFilter::ANY,
                }),
                ..ActivationCost::mana_and_tap(generic(1))
            },
            &[Instruction::draw(2)],
        ),
    ],
    ..CardRules::EMPTY
};
