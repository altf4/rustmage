// Direct typed Oracle/XMage behavior; full printed obligations pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        prepared_spell: Some(Card(5359)),
        enters_prepared: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::CounterUnlessPay {
                cost: generic(2),
                subject: CounterSubject::Related,
                exile: false,
                unpaid_skip: 0,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::ExileGraveyard,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::ANY,
                    amount: AmountValue::Fixed(8),
                    optional_skip: Some(1),
                },
                Instruction::PrepareSource,
            ],
        },
    ],
    ..CardRules::EMPTY
};
