use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const RETURN: CardRules = CardRules {
    effect: Effect::Creature(10, 10),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::SacrificePermanents(2),
                    filter: SacrificeFilter {
                        subtype: Some("Eldrazi"),
                        additional_subtype: Some("Scion"),
                        ..SacrificeFilter::ANY
                    },
                }),
                ..ActivationCost::ZERO
            },
            &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
        )
    }],
    ..CardRules::EMPTY
};

const ADD_SCION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::ChangeCreatureTypesUntilEndTurn {
            subject: Subject::Targets,
            types: &["Scion"],
            additional: true,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn a_two_permanent_sacrifice_checks_both_live_subtypes_on_each_object() {
    let source = Card::from_name("Darksteel Colossus").unwrap();
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(source, &RETURN), (spell, &ADD_SCION)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, source, Zone::Graveyard);
    let changeling = put(&mut game, player, "Universal Automaton", Zone::Battlefield);
    let eldrazi_only = put(&mut game, player, "Kozilek's Channeler", Zone::Battlefield);
    let other_eldrazi = put(&mut game, player, "Kozilek's Channeler", Zone::Battlefield);
    let scion_only = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let opposing = put(
        &mut game,
        player.other(),
        "Universal Automaton",
        Zone::Battlefield,
    );
    let announce = Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    let make_scion = spawn(&mut game, player, spell, Zone::Hand);
    cast(&mut game, make_scion, Some(Target::Card(scion_only)));
    settle(&mut game);
    assert!(game.has_subtype(scion_only, "Scion") && !game.has_subtype(scion_only, "Eldrazi"));
    assert!(!game.legal_actions().contains(&announce));
    reject(&mut game, announce.clone());

    let make_scion = spawn(&mut game, player, spell, Zone::Hand);
    cast(&mut game, make_scion, Some(Target::Card(other_eldrazi)));
    settle(&mut game);
    assert!(game.has_subtype(other_eldrazi, "Scion") && game.has_subtype(other_eldrazi, "Eldrazi"));

    act(&mut game, announce);
    let choices = game.observe(player).additional_cost.unwrap().candidates;
    assert_eq!(
        choices,
        [game.object_ref(changeling), game.object_ref(other_eldrazi)]
    );
    for invalid in [eldrazi_only, scion_only, opposing] {
        let object = game.object_ref(invalid);
        let action = Action::ChooseAdditionalCost { object };
        assert!(!game.legal_actions().contains(&action));
        reject(&mut game, action);
    }

    fn apply_both(game: &mut Game, action: Action) {
        let actor = game.actor().unwrap();
        let revision = game.revision();
        let before = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|row| row == &action)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(actor, revision, index).unwrap();
        act(game, action.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&before).unwrap();
        act(&mut indexed, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
    }

    let first = Action::ChooseAdditionalCost {
        object: game.object_ref(changeling),
    };
    apply_both(&mut game, first.clone());
    reject(&mut game, first);
    assert!(game.on_battlefield(changeling));
    assert!(game.on_battlefield(other_eldrazi));
    let second = Action::ChooseAdditionalCost {
        object: game.object_ref(other_eldrazi),
    };
    apply_both(&mut game, second);
    if game
        .legal_actions()
        .contains(&Action::FinishAdditionalCostGroup)
    {
        apply_both(&mut game, Action::FinishAdditionalCostGroup);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.object_view(changeling).zone, Zone::Graveyard);
    assert_eq!(game.object_view(other_eldrazi).zone, Zone::Graveyard);
    for unspent in [eldrazi_only, scion_only, opposing] {
        assert!(game.on_battlefield(unspent));
    }
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Hand);
}
