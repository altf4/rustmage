use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const DISCARD_TO_BOUNCE: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE))),
    aura: Some(AuraSpec::CREATURE),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::ZERO
        },
        &[Instruction::ReturnAttachedPermanentToHand],
    )],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn paid_bounce_uses_the_last_exact_attachment_and_returns_it_to_its_owner() {
    let definition = Card::from_name("Holy Strength").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &DISCARD_TO_BOUNCE)]);
    let player = Player::P0;
    let opponent = player.other();
    for (move_aura, blink_bearer) in [(false, false), (true, false), (true, true)] {
        let mut game = scenario(player);
        let first = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
        let second = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        let aura = spawn(&mut game, player, definition, Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(first)));
        settle(&mut game);
        let card = put(&mut game, player, "Forest", Zone::Hand);
        assert_eq!(
            game.object_view(aura).attached_to,
            Some(game.object_ref(first))
        );
        assert_eq!(game.actor(), Some(player));
        act(
            &mut game,
            Action::AnnounceActivate {
                card: aura,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        let discard = Action::ChooseAdditionalCost {
            object: game.object_ref(card),
        };
        act(&mut game, discard);
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);

        if move_aura {
            let finesse = put(&mut game, player, "Aura Finesse", Zone::Hand);
            announce(
                &mut game,
                finesse,
                &[Target::Card(aura), Target::Card(second)],
            );
            pass_pair(&mut game);
            assert_eq!(
                game.object_view(aura).attached_to,
                Some(game.object_ref(second))
            );
            let removal = put(&mut game, opponent, "Disenchant", Zone::Hand);
            act(&mut game, Action::Pass);
            cast(&mut game, removal, Some(Target::Card(aura)));
            pass_pair(&mut game);
            assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
            if blink_bearer {
                let old = game.object_ref(second);
                let flicker = put(&mut game, opponent, "Cloudshift", Zone::Hand);
                act(&mut game, Action::Pass);
                cast(&mut game, flicker, Some(Target::Card(second)));
                pass_pair(&mut game);
                assert_ne!(game.object_ref(second), old);
            }
        }

        settle(&mut game);
        let bounced = if move_aura { second } else { first };
        assert_eq!(game.on_battlefield(first), move_aura);
        assert_eq!(game.on_battlefield(second), !move_aura || blink_bearer);
        if !blink_bearer {
            assert_eq!(game.object_view(bounced).zone, Zone::Hand);
            assert_eq!(game.object_view(bounced).owner, opponent);
        }
    }
}
