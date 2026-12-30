use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    coupled_x(audit);
    sacrifice_with_fallback(audit);
    ordered_graveyard_groups(audit);
}

fn coupled_x(audit: &mut Audit) {
    const SOURCE: CardRules = CardRules {
        enters: InitialCounters {
            plus_one: 3,
            ..CardRules::EMPTY.enters
        },
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
            ..ability(&[
                Instruction::ActivationXWithSourceCounters {
                    kind: CounterKind::PlusOne,
                },
                Instruction::Damage {
                    amount: AmountValue::ChosenX,
                    mode: DamageMode::Normal,
                },
            ])
        }],
        ..opener(2, 2)
    };
    let mut t = Deal::new(&["Bear Cub"])
        .rules("Bear Cub", &SOURCE)
        .start(audit);
    let source = t.id("Bear Cub");
    assert_eq!(t.game().counter_count(source, CounterKind::PlusOne), 3);
    t.announce_ability("Bear Cub", 0);
    assert_eq!(
        t.game().x_choice().unwrap().intervals,
        [XInterval {
            minimum: 0,
            maximum: 3,
        }]
    );
    t.reject(Action::ChooseX { value: 4 });
    t.act(Action::ChooseX { value: 2 });
    t.act(Action::ChooseTarget {
        target: Target::Player(P1),
    });
    t.finish_payment();
    assert_eq!(t.game().counter_count(source, CounterKind::PlusOne), 1);
    assert!(t.game().object_view(source).tapped);
    t.pass();
    assert_eq!(t.game().observe(P1).players[P1.index()].life, 18);
}

fn sacrifice_with_fallback(audit: &mut Audit) {
    const BODY: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::EachPlayerSacrificesOneOfKindsElseDiscards(
                1 | PLANESWALKER_KIND,
            )],
        }],
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Grizzly Bears"])
        .other(&["Opt"])
        .rules("Grizzly Bears", &BODY)
        .start(audit);
    t.resolve("Grizzly Bears");
    t.pass();
    assert_eq!(t.kind(), K::EffectChoice);
    t.act(Action::Sacrifice {
        object: t.game().object_ref(t.id("Grizzly Bears")),
    });
    assert_eq!(
        t.game().object_view(t.id("Grizzly Bears")).zone,
        Zone::Graveyard
    );
    assert_eq!(t.game().actor(), Some(P1));
    t.act(Action::Discard { card: t.id("Opt") });
    assert_eq!(t.game().object_view(t.id("Opt")).zone, Zone::Graveyard);
}

fn ordered_graveyard_groups(audit: &mut Audit) {
    const MILL: CardRules = spell(&[Instruction::mill(PlayerSet::Controller, 2)]);
    const RETURN: CardRules = spell(&[Instruction::ReturnGraveyardCreaturesOnePerManaValue(&[
        1, 2, 3,
    ])]);
    let mut t = Deal::new(&["Opt", "Consider"])
        .rules("Opt", &MILL)
        .rules("Consider", &RETURN)
        .top(&["Llanowar Elves", "Warden of Evos Isle"])
        .start(audit);
    t.resolve("Opt");
    t.resolve("Consider");
    assert_eq!(t.kind(), K::EffectChoice);
    let elf = t.id("Llanowar Elves");
    let giant = t.id("Warden of Evos Isle");
    let exact = |game: &Game, card| Action::ChooseEffectObject {
        object: game.object_ref(card),
    };
    t.reject(exact(t.game(), giant));
    t.act(exact(t.game(), elf));
    assert_eq!(t.game().object_view(elf).zone, Zone::Graveyard);
    t.act(exact(t.game(), giant));
    assert_eq!(t.game().object_view(elf).zone, Zone::Battlefield);
    assert_eq!(t.game().object_view(giant).zone, Zone::Battlefield);
}
