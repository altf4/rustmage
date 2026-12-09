const GRAVEYARD: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 0,
    relation: 0,
    other: false,
    nonland: true,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayLandFromGraveyard],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        cycling: false,
        exhaust: false,
        guard: ActivationGuard::Always,
        once_per_turn: false,
        origin: ActivationOrigin::Battlefield,
        sorcery: true,
        targets: one(TargetRule::Filtered {
            base: &GRAVEYARD,
            predicate: &TargetPredicate::Permanent,
        }),
        program: &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::SpellsCastThisTurn,
                    minimum: None,
                    maximum: Some(0),
                },
                skip: 3,
            },
            Instruction::CastTargetedGraveyardPaid {
                spend_any_mana: false,
                exile_on_graveyard: false,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::OtherSpellsCastThisTurn,
                minimum: 1,
                skip: 1,
            },
            Instruction::ProhibitControllerCastingThisTurn,
        ],
    }],
    ..CardRules::EMPTY
};
