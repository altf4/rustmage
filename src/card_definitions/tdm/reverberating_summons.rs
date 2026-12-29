// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::SpellsCastThisTurn, 2),
            event: &TriggerCondition::EACH_BEGINNING_OF_COMBAT,
        },
        &[Instruction::animate(
            Subject::Source,
            &AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Named(&["Monk"]),
                base: Some((3, 3)),
                keywords: Keywords::HASTE,
                duration: AnimationDuration::EndOfTurn,
            },
        )],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::DiscardHand,
                filter: SacrificeFilter::ANY,
            }),
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red]))
        },
        &[Instruction::draw(2)],
    )],
    ..CardRules::EMPTY
};
