const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

const fn saprolings(amount: u32) -> AdditionalCost {
    AdditionalCost {
        kind: EffectChoiceKind::SacrificePermanents(amount),
        filter: SacrificeFilter {
            subtype: Some("Saproling"),
            ..SacrificeFilter::ANY
        },
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::REACH,
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileOpposingCreatureDeath { ability: 0 }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::create_tokens(Card(6979), 1)],
    )],
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(saprolings(1)),
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green]))
            },
            program: &[Instruction::grow(Subject::Source, 2, 2)],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(saprolings(2)),
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
            },
            program: &[Instruction::draw(1)],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
