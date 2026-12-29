// Complete Oracle body and pinned XMage behavior; see paired provenance.
const fn loyalty(amount: i32) -> ActivationCost {
    ActivationCost {
        loyalty: Some(amount),
        ..ActivationCost::ZERO
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        cast_after_first_three_turns: true,
        ..CardExtras::EMPTY
    },
    // A delayed trigger, created by the ultimate, is not a battlefield ability.
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: None,
        }),
        &[Instruction::CopyPreparedCastSpell],
    )],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                loyalty(1),
                &[Instruction::draw(1), Instruction::discard(1)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                loyalty(1),
                &[Instruction::ChooseObjects {
                    kind: EffectChoiceKind::HandPlot { maximum: 3 },
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::ANY,
                    amount: AmountValue::Fixed(1),
                    optional_skip: Some(0),
                }],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                loyalty(-6),
                &[Instruction::CopySpellsThisTurn { ability: 0 }],
            )
        },
    ],
    ..CardRules::EMPTY
};
