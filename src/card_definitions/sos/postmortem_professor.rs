// Whole-card typed Oracle behavior; complete XMage source pinned beside this file.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CombatRestriction(
            CombatRestriction {
                subject: Subject::Source,
                attack: false,
                block: true,
                unless: None,
            },
        )],
    }],
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1)),
        Instruction::gain_life(1),
    ])],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ExileGraveyard,
                    filter: SacrificeFilter {
                        kinds: INSTANT_OR_SORCERY,
                        ..SacrificeFilter::ANY
                    },
                }),
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
            },
            &[Instruction::ReturnSource(ReturnSpec::OWNER)],
        )
    }],
    ..CardRules::EMPTY
};
