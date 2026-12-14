use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, object, one};
use rustmage_core::{cards::*, engine::*};

const EXILE_THEN_OFFER: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(0)),
        &[
            Instruction::Exile,
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::HandPermanent {
                    maximum: u64::MAX,
                    tapped: true,
                },
                players: PlayerSet::TargetController,
                filter: SacrificeFilter {
                    kinds: 0,
                    source_only: false,
                    other: false,
                    nonland: false,
                    tokens: None,
                    keywords: Keywords::NONE,
                    subtype: None,
                    artifact_enchantment_or_token: false,
                },
                amount: 1,
                optional_skip: Some(0),
            },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn the_targets_last_controller_can_put_their_private_selection_onto_the_battlefield() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &EXILE_THEN_OFFER)]);
    for p in [Player::P0, Player::P1] {
        let q = p.other();
        let mut game = scenario(p);
        let taken = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        game.state.objects[taken as usize].controller = q;
        let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
        let recipient = put(&mut game, q, "Hill Giant", Zone::Hand);
        let ineligible = put(&mut game, q, "Opt", Zone::Hand);
        let unattached_aura = put(&mut game, q, "Pacifism", Zone::Hand);
        let foreign = put(&mut game, p, "Bear Cub", Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(taken)));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.object_view(taken).zone, Zone::Exile);
        assert_eq!(game.actor(), Some(q));
        assert!(game.observe(p).effect_choice.is_none());
        assert!(game.observe(q).effect_choice.is_some());
        for card in [ineligible, unattached_aura, foreign] {
            let object = game.object_ref(card);
            reject(&mut game, Action::PutHandPermanent { object });
        }
        let search = game.snapshot();
        let action = Action::PutHandPermanent {
            object: game.object_ref(recipient),
        };
        assert!(game.apply(p, action.clone()).is_err());
        assert_eq!(game.snapshot(), search);
        let index = game
            .legal_actions()
            .iter()
            .position(|a| a == &action)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(q, indexed.revision(), index).unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        let entrant = game.object_view(recipient);
        assert_eq!(
            (entrant.zone, entrant.controller, entrant.tapped),
            (Zone::Battlefield, q, true)
        );
        indexed.restore(&search).unwrap();
        act(&mut indexed, Action::DeclineHandEntry);
        assert_eq!(indexed.object_view(recipient).zone, Zone::Hand);
        assert_eq!(indexed.object_view(foreign).zone, Zone::Hand);
    }
}

#[test]
fn a_legal_aura_uses_the_hand_chooser_for_its_attachment_and_control() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &EXILE_THEN_OFFER)]);
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
    let taken = put(&mut game, q, "Goldvein Pick", Zone::Battlefield);
    let aura = put(&mut game, q, "Pacifism", Zone::Hand);
    let host = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, spell, Some(Target::Card(taken)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let object = game.object_ref(aura);
    act(&mut game, Action::PutHandPermanent { object });
    assert_eq!(game.actor(), Some(q));
    let object = game.object_ref(host);
    act(&mut game, Action::ChooseAuraAttachment { object });
    let entrant = game.object_view(aura);
    assert_eq!((entrant.controller, entrant.attached_to), (q, Some(object)));
}
