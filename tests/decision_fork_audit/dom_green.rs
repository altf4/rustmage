use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    exact_land_return_payment(audit);
}

fn exact_land_return_payment(audit: &mut Audit) {
    const RETURNER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            cost: ActivationCost {
                generic: 1,
                colored: [0, 0, 0, 0, 1, 0],
                mana_component: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ReturnLands(2),
                    filter: SacrificeFilter {
                        kinds: 2,
                        other: false,
                        keywords: Keywords::NONE,
                        source_only: false,
                        nonland: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                    },
                }),
                ..ActivationCost::ZERO
            },
            ..ability(&[Instruction::ReturnSourceToHand(TargetZone::Graveyard)])
        }],
        ..CardRules::EMPTY
    };
    let mut trial = Deal::new(&["Hill Giant", "Island", "Shock"])
        .rules("Hill Giant", &RETURNER)
        .start(audit);
    let forest = trial.id("Forest");
    trial.act(Action::PlayLand { card: forest });
    let island = trial.id("Island");
    let source = trial.id("Hill Giant");
    trial.resolve("Hill Giant");
    trial.cast("Shock", Some(Target::Card(source)));
    trial.pass();
    assert_eq!(trial.game().object_view(source).zone, Zone::Graveyard);
    trial.main_phase(3);
    trial.act(Action::PlayLand { card: island });
    trial.announce_ability("Hill Giant", 0);
    assert_eq!(trial.kind(), K::AdditionalCost);
    let choice = |land| Action::ChooseAdditionalCost {
        object: trial.game().object_ref(land),
    };
    let first = choice(forest);
    let second = choice(island);
    trial.act(first.clone());
    assert_eq!(trial.kind(), K::AdditionalCost);
    assert_eq!(trial.game().object_view(forest).zone, Zone::Battlefield);
    trial.raw(second.clone(), first);
    trial.act(second);
    trial.act(Action::TapMana { card: forest });
    trial.act(Action::TapMana { card: island });
    trial.pay();
    assert_eq!(trial.game().object_view(forest).zone, Zone::Hand);
    assert_eq!(trial.game().object_view(island).zone, Zone::Hand);
    assert_eq!(trial.game().object_view(source).zone, Zone::Graveyard);
    trial.pass();
    assert_eq!(trial.game().object_view(source).zone, Zone::Hand);
}
