// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red])),
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::TRAMPLE,
            },
            Instruction::IfThisAbilityResolutionNumber { number: 3, skip: 1 },
            Instruction::AddMana(ManaProduction::colored(ChoiceColor::Red, 4)),
        ],
    )],

    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Behold,
            filter: SacrificeFilter {
                other: true,
                subtype: Some("Elemental"),
                ..SacrificeFilter::ANY
            },
        }),
        cost_alternatives: &[ManaCost::with_symbols(2, &[ChoiceColor::Red])],
        mana_alternative_replaces_additional: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
