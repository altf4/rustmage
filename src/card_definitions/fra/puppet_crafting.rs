// Direct Oracle and pinned XMage rules; gated pending validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Union(&[
        TargetRule::ARTIFACT,
        TargetRule::Filtered {
            base: &TargetRule::ENCHANTMENT,
            predicate: &TargetPredicate::WithoutSubtype("Aura"),
        },
    ]))),
    aura: Some(AuraSpec {
        kinds: ARTIFACT_KIND | ENCHANTMENT_KIND,
        relation: CastRelation::Any,
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::AttachedCharacteristics(
            &AttachedCharacteristics {
                name: None,
                form: PermanentForm::AddCreature,
                creature_types: &["Construct"],
                colors: &[],
                base: Some((5, 5)),
            },
        )],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Green])),
            &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
        )
    }],
    extras: &CardExtras {
        aura_artifact_or_non_aura_enchantment: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
