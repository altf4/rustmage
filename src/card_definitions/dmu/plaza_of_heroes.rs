pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::any_color(1),
            quality: &ManaQuality::restricted(ManaRestriction::LegendarySpell),
        })]),
        ActivatedAbility::tap(&[Instruction::AddMana(
            ManaProduction::TapLegendaryPermanentColor,
        )]),
        ActivatedAbility::battlefield(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana_and_tap(generic(3))
            },
            one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Legendary,
            }),
            &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
