use super::*;
use Instruction::*;

const BODY: CardRules = opener(2, 2);
const MILL: CardRules = spell(&[Mill(PlayerSet::Controller, MillAmount::Fixed(3))]);

pub(super) fn exercise(audit: &mut Audit) {
    tap(audit);
    graveyard(audit);
    let mut t = Deal::new(&["Gingerbrute", "Feed the Cycle"])
        .other(&["Hill Giant"])
        .rules("Hill Giant", &BODY)
        .start(audit);
    t.resolve("Gingerbrute");
    t.announce("Feed the Cycle");
    t.act(Action::ChooseForageRoute {
        route: ForageRoute::Food,
    });
    t.target_card("Hill Giant");
    t.pick(|a| matches!(a, Action::ChooseForage { .. }));
    t.pay();
}

fn tap(audit: &mut Audit) {
    const IMPROVISE: CardRules = CardRules {
        extras: &CardExtras {
            has_improvise: true,
            ..CardExtras::EMPTY
        },
        ..spell(&[Draw(PlayerSet::Controller, 1)])
    };
    const WATER: CardRules = CardRules {
        extras: &CardExtras {
            waterbend_additional: Some(WaterbendAdditional::Optional(2)),
            ..CardExtras::EMPTY
        },
        ..spell(&[Draw(PlayerSet::Controller, 1)])
    };
    const TAP: CardRules = CardRules {
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                generic: 4,
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            ..ability(&[
                TapCreaturesForActivationMana,
                Draw(PlayerSet::Controller, 1),
            ])
        }],
        ..BODY
    };
    for (spell, begin) in [
        ("Quick Study", Action::BeginWaterbend),
        ("Thunderhead Squadron", Action::BeginConvoke),
        ("Divination", Action::BeginImprovise),
        ("Grizzly Bears", Action::BeginCreatureTapPayment),
    ] {
        let mut t = Deal::new(&["Gingerbrute", spell])
            .rules("Divination", &IMPROVISE)
            .rules("Quick Study", &WATER)
            .rules("Gingerbrute", &BODY)
            .rules("Grizzly Bears", &TAP)
            .start(audit);
        if begin == Action::BeginCreatureTapPayment {
            t.announce_ability(spell, 0);
        } else {
            t.announce(spell);
        }
        if begin == Action::BeginWaterbend {
            t.act(Action::ChooseWaterbendCost { pay: true })
        }
        t.act(begin);
        t.pick(|a| {
            matches!(
                a,
                Action::ChooseImproviser { .. }
                    | Action::ChooseWaterbender { .. }
                    | Action::ChooseConvoker { .. }
                    | Action::ChooseCreatureTapPayment { .. }
            )
        });
        t.pay();
    }
}

fn graveyard(audit: &mut Audit) {
    const DELVE: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::SpellDelve(CastFilter::Any)],
        }],
        ..BODY
    };
    {
        let mut t = Deal::new(&["Opt", "Divination", "Bear Cub"])
            .rules("Opt", &MILL)
            .rules("Bear Cub", &DELVE)
            .start(audit);
        t.resolve("Opt");
        t.announce("Divination");
        t.act(Action::BeginDelve);
        t.first(K::CastCosts);
        t.pick(|a| matches!(a, Action::ChooseDelver { .. }));
        t.pay();
    }
    {
        let mut t = Deal::new(&["Opt", "Bear Cub"])
            .top(&["Mammoth Bellow"])
            .rules("Opt", &MILL)
            .rules("Bear Cub", &BODY)
            .start(audit);
        t.resolve("Opt");
        t.act(Action::AnnounceHarmonize {
            card: t.id("Mammoth Bellow"),
        });
        t.pick(|a| matches!(a, Action::ChooseHarmonizer { object: Some(_) }));
        t.finish_payment();
    }
    {
        let mut t = Deal::new(&["Opt", "Analyze the Pollen"])
            .top(&["Gigantosaurus", "Shivan Dragon"])
            .rules("Opt", &MILL)
            .start(audit);
        t.resolve("Opt");
        t.announce("Analyze the Pollen");
        t.act(Action::ChooseCollectEvidence { collect: true });
        for name in ["Gigantosaurus", "Shivan Dragon"] {
            t.act(Action::ChooseEvidence {
                object: t.game().object_ref(t.id(name)),
            });
        }
        t.act(Action::FinishEvidence);
        t.pay();
    }
}

#[test]
fn gristle_glutton_can_pay_in_a_fork_with_opposing_ironheart() {
    let mut audit = Audit::default();
    let glutton = "Gristle Glutton";
    let ironheart = "Ironheart, Clever Champion";
    let mut t = Deal::new(&[glutton])
        .other(&[STARTER, ironheart])
        .start(&mut audit);
    t.resolve(glutton);
    t.main_phase(2);
    t.pick(|a| matches!(a, Action::ActivateMana { .. }));
    t.resolve(ironheart);
    t.main_phase(3);
    t.announce_ability(glutton, 0);
    t.act(Action::BeginOrderedCosts);
    t.act(Action::ChooseCastCost { clause: 0 });
    assert_eq!(t.kind(), K::PayCosts);
    t.act(Action::PayCosts { payment: [0; 6] });
    t.finish_payment();
    assert!(t.game().object_view(t.id(glutton)).tapped);
}
