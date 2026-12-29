const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        },
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::TapPermanents(2),
                players: PlayerSet::Controller,
                filter: SacrificeFilter::CREATURE,
                amount: AmountValue::Fixed(2),
                optional_skip: Some(1),
            },
            Instruction::draw(1),
        ],
    )],
    activated: &[ActivatedAbility {
        cost: ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::White; 2])),
        program: &[Instruction::affect_group(
            BattlefieldGroup::YOUR_CREATURES,
            BattlefieldGroupEffect::Modify {
                power: 1,
                toughness: 1,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::VIGILANCE,
            },
        )],
        ..ABILITY
    }],
    ..CardRules::EMPTY
};
