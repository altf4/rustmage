// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileTopLibraryRemember {
                players: PlayerSet::DamagedPlayer,
                amount: AmountValue::Fixed(1),
            },
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: 17,
                    ..SacrificeFilter::OTHER_CREATURE
                },
                amount: 1,
                optional_skip: Some(1),
            },
            Instruction::GrantExiledResultFlexiblePlay,
        ],
    }],
    ..CardRules::EMPTY
};
