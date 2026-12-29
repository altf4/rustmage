// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::CreateRole {
        token: Card(5330),
        subject: Subject::Source,
    }])],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::SacrificeAttachedPermanent,
                    filter: SacrificeFilter {
                        subtype: Some("Aura"),
                        ..SacrificeFilter::ANY
                    },
                }),
                ..ActivationCost::mana(generic(1))
            },
            one(TargetRule::OPPOSING_CREATURE),
            &[Instruction::ExileIfDiesThisTurn, Instruction::FightSource],
        )
    }],
    ..CardRules::EMPTY
};
