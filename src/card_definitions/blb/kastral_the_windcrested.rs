const MODES: &[SpellMode] = &[
    SpellMode {
        text: "You may put a Bird creature card from your hand or graveyard onto the battlefield with a finality counter.",
        targets: TargetPlan::NONE,
        program: &[Instruction::MayDeployFromHandOrGraveyard {
            filter: SearchFilter::Subtype("Bird"),
            counter: CounterKind::Finality,
        }],
    },
    SpellMode {
        text: "Put a +1/+1 counter on each Bird you control.",
        targets: TargetPlan::NONE,
        program: &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::YOUR_PERMANENTS,
            predicates: &[TargetPredicate::Subtype("Bird")],
            effect: BattlefieldGroupEffect::AddCounters {
                kind: CounterKind::PlusOne,
                amount: AmountValue::Fixed(1),
                remember: false,
            },
        }],
    },
    SpellMode {
        text: "Draw a card.",
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    },
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::ControlledSubtypes(&["Bird"]),
            combat_only: true,
            opponent_only: false,
            one_or_more: true,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(MODES)],
    }],
    ..CardRules::EMPTY
};
